//! The Coven Matriarch: a witch whose brews kept working after the brewer was gone. One phase.
//! Its flasks circle it before flying, the ground boils where it decides, and it calls the coven
//! when pressed.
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

use crate::common::summoned::moves::{self, Ring, RingDefaults, Style};
use crate::common::summoned::specials::{self, Orbit, OrbitDefaults, Zone, ZoneDefaults};

mod vanish;

pub const KIND: &str = "minecraft:witch";
pub const NAME: &str = "witch";
pub const MARKER_TAG: &str = "just_another_bosses.witch";

const OWN_NAME: &str = "The Coven Matriarch";
const REACH: f64 = 36.0;
/// 16 x a witch's 26 HP = 416 effective HP: magic does the work, her body does not.
const FIGHT_SCALE: f64 = 16.0;

const POTION: &str = "minecraft:splash_potion";
const STAND: &str = "minecraft:brewing_stand";
const WART: &str = "minecraft:nether_wart_block";
const WART_ITEM: &str = "minecraft:nether_wart";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(WART), Some(WART), Some(WART)],
    [Some(WART), None, Some(WART)],
    [Some(WART), Some(WART), Some(WART)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "purple",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The cauldron is cold, and her brews are finally still.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I brewed these potions with power from the Rift, and they are mine.",
    text_color: "light_purple",
    size: 1.2,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "witch",
    title: "The Coven Matriarch",
    description: "Break the hex that outlived its maker",
    icon: STAND,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop 8 nether wart at the center",
        ],
        offering: Some((WART_ITEM, 8)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: WART_ITEM,
    count: 8,
    icon: STAND,
    glow: 0xA050B0,
    sound: "minecraft:entity.witch.ambient",
};

const FLASKS: OrbitDefaults = OrbitDefaults {
    shots: 4.0,
    wind_up: 0.5,
    interval: 0.5,
    fall: 0.7,
    warn: 0.4,
    radius: 2.4,
    damage: 5.0,
    scale: 1.1,
    range: 34.0,
    blocks: false,
};

const HEX: RingDefaults = RingDefaults {
    wind_up: 1.1,
    jitter: 0.4,
    warn: 0.5,
    radius: 3.5,
    damage: 6.0,
    ground: 1.2,
    height: 1.0,
    scale: 1.0,
};

const OVERBOIL: ZoneDefaults = ZoneDefaults {
    wind_up: 1.2,
    jitter: 0.4,
    warn: 0.5,
    radius: 4.0,
    duration: 4.5,
    pulse: 0.8,
    damage: 4.0,
    scale: 1.0,
};

const FLASKS_CUE: Cue = &[
    cue::layer(0, "entity.witch.throw", 1.0, 1.7),
    cue::layer(0, "entity.witch.ambient", 0.7, 1.9),
    cue::layer(6, "entity.splash_potion.break", 0.8, 1.5),
];
const HEX_CUE: Cue = &[
    cue::layer(0, "entity.witch.ambient", 1.0, 2.0),
    cue::layer(0, "block.brewing_stand.brew", 0.7, 1.8),
    cue::layer(4, "entity.witch.throw", 0.7, 1.5),
];
const OVERBOIL_CUE: Cue = &[
    cue::layer(0, "block.brewing_stand.brew", 0.9, 1.3),
    cue::layer(0, "entity.witch.ambient", 0.8, 1.5),
    cue::layer(5, "entity.generic.extinguish_fire", 0.6, 1.2),
];
const COVEN_CUE: Cue = &[
    cue::layer(0, "entity.witch.ambient", 1.2, 2.0),
    cue::layer(0, "entity.witch.throw", 0.8, 1.8),
    cue::layer(4, "block.brewing_stand.brew", 0.7, 1.5),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 1.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 40,
    recovery_seconds: 1.3,
    base_armor: 6.0,
    base_toughness: 2.0,
    melee_damage: 8.0,
    knockback: 0.2,
    fire_resistance: false,
    icon: STAND,
    glow: 0xA050B0,
    transition_sound: "minecraft:entity.witch.ambient",
    death_sound: "minecraft:entity.witch.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Hex::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Coven Matriarch, a witch whose brews kept working after the brewer was gone. Saved\n\
         # changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&specials::orbit_config("flasks", &FLASKS));
    text.push_str(&moves::ring_config("hex", &HEX));
    text.push_str(&specials::zone_config("overboil", &OVERBOIL));
    text.push_str(
        "\n[vanish]\n\
         # How far it slips away, and how long the puff hangs.\n\
         distance = 8\n\
         seconds = 0.4\n",
    );
    text.push_str(
        "\n[coven]\n\
         # How many witches answer the call.\n\
         count = 2\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How much nether wart the altar's offering needs.\n\
         offering_count = 8\n",
    );
    text
}

struct Settings {
    coven: usize,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            coven: values.count("coven.count", 2, 0, 8),
        }
    }
}

pub struct Hex {
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Hex {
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
        if settings.coven == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, KIND, settings.coven, 3.0);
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

impl Brain for Hex {
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            (POTION, EquipmentSlot::MainHand, "The Unbound Brew"),
            ("minecraft:potion", EquipmentSlot::OffHand, "Last Measure"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());

        let flasks = Style {
            cue: FLASKS_CUE,
            ground: particles.reverse_portal,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.splash_potion.break",
            kind: Kind::Soul,
            icon: POTION,
            glow: 0xA050B0,
        };
        let hex = Style {
            cue: HEX_CUE,
            ground: particles.reverse_portal,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.brewing_stand.brew",
            kind: Kind::Soul,
            icon: "minecraft:nether_wart",
            glow: 0xA050B0,
        };
        let overboil = Style {
            cue: OVERBOIL_CUE,
            ground: particles.reverse_portal,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.brewing_stand.brew",
            kind: Kind::Soul,
            icon: "minecraft:cauldron",
            glow: 0xA050B0,
        };
        let coven = Style {
            cue: COVEN_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.witch.ambient",
            kind: Kind::Soul,
            icon: "",
            glow: 0,
        };

        let low = cx.health_fraction() <= 0.5;
        let roll = rng.unit();
        if !low {
            if roll < 0.45 {
                Orbit::start(cx, rng, target.id(), NAME, "flasks", &FLASKS, flasks)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else if roll < 0.75 {
                vanish::Vanish::start(cx, rng, target.id())
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                self.adds.retain(|id| Self::alive(cx, *id));
                if self.adds.is_empty() {
                    self.call(cx, coven)
                } else {
                    Orbit::start(cx, rng, target.id(), NAME, "flasks", &FLASKS, flasks)
                        .map(|move_| Box::new(move_) as Box<dyn Attack>)
                }
            }
        } else if roll < 0.22 {
            Orbit::start(cx, rng, target.id(), NAME, "flasks", &FLASKS, flasks)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.42 {
            let aim = cx.aim_at(Some(target.id()), REACH)?;
            Ring::start(cx, rng, aim, NAME, "hex", &HEX, hex)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.62 {
            let aim = cx.aim_at(Some(target.id()), REACH)?;
            Zone::start(cx, rng, aim, NAME, "overboil", &OVERBOIL, overboil)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.80 {
            vanish::Vanish::start(cx, rng, target.id())
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.call(cx, coven)
            } else {
                let aim = cx.aim_at(Some(target.id()), REACH)?;
                Zone::start(cx, rng, aim, NAME, "overboil", &OVERBOIL, overboil)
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
                fx::points(cx.host, cx.level, particles.reverse_portal, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.witch.ambient",
                eyes,
                3.0,
                0.7,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [0.9; 3], 0.05, 30);
            fx::burst(cx.host, cx.level, particles.reverse_portal, eyes, [0.6; 3], 0.05, 20);
        }
    }

    fn rate(&self, _phase: usize, health: f32) -> f64 {
        if health > 0.5 { 1.0 } else { 1.5 }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                at,
                [0.9; 3],
                0.1,
                40,
            );
            fx::burst(cx.host, cx.level, particles.reverse_portal, at, [0.8; 3], 0.05, 30);
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves::discard(host, &mut self.adds);
    }
}
