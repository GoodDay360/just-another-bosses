//! The Rimebound Archer: a stray that kept its post long after the cold took it. One phase.
//! It looses a long shot down a marked lane, drops icicles on its mark, freezes the ground solid,
//! and calls the rest of its watch.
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

use crate::common::summoned::moves::{self, Burst, BurstDefaults, Style};
use crate::common::summoned::specials::{self, Line, LineDefaults, Steps, StepsDefaults, Zone, ZoneDefaults};

pub const KIND: &str = "minecraft:stray";
pub const NAME: &str = "stray";
pub const MARKER_TAG: &str = "just_another_bosses.stray";

const OWN_NAME: &str = "The Rimebound Archer";
const REACH: f64 = 40.0;
/// 20 x a skeleton's 20 HP = 400 effective HP. Its bow does the work; its body does not.
const FIGHT_SCALE: f64 = 20.0;

const BOW: &str = "minecraft:bow";
const ARROW: &str = "minecraft:tipped_arrow";
const SNOW: &str = "minecraft:snow_block";
const PACKED_ICE: &str = "minecraft:packed_ice";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(PACKED_ICE), Some(SNOW), Some(PACKED_ICE)],
    [Some(SNOW), None, Some(SNOW)],
    [Some(PACKED_ICE), Some(SNOW), Some(PACKED_ICE)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "blue",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The watch is over, and the archer is finally free.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I was ordered to hold this post, and no one has released me.",
    text_color: "aqua",
    size: 1.15,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "stray",
    title: "The Rimebound Archer",
    description: "Release the archer from its watch",
    icon: ARROW,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop 8 tipped arrows at the center",
        ],
        offering: Some((ARROW, 8)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: ARROW,
    count: 8,
    icon: ARROW,
    glow: 0x9FD4E8,
    sound: "minecraft:entity.stray.ambient",
};

const GLACIAL: LineDefaults = LineDefaults {
    wind_up: 1.0,
    jitter: 0.35,
    lock: 0.35,
    width: 1.2,
    range: 40.0,
    damage: 12.0,
    travel: 0.25,
    scale: 2.4,
    blocks: true,
};

const ICICLE: StepsDefaults = StepsDefaults {
    count: 4.0,
    interval: 0.5,
    wind_up: 0.8,
    jitter: 0.25,
    warn: 0.35,
    radius: 2.0,
    damage: 8.0,
    drop_height: 16.0,
    scale: 1.2,
};

const RIME: ZoneDefaults = ZoneDefaults {
    wind_up: 1.1,
    jitter: 0.4,
    warn: 0.45,
    radius: 4.5,
    duration: 4.5,
    pulse: 0.9,
    damage: 3.0,
    scale: 1.0,
};

const SNAP: BurstDefaults = BurstDefaults {
    charge: 1.0,
    radius: 7.0,
    speed: 0.8,
    band: 0.8,
    height: 1.4,
    damage: 7.0,
};

const GLACIAL_CUE: Cue = &[
    cue::layer(0, "entity.arrow.shoot", 0.9, 1.7),
    cue::layer(0, "block.glass.break", 0.6, 1.8),
    cue::layer(5, "entity.stray.ambient", 0.8, 1.4),
];
const ICICLE_CUE: Cue = &[
    cue::layer(0, "block.snow.break", 0.8, 1.6),
    cue::layer(0, "block.glass.break", 0.6, 1.6),
    cue::layer(5, "entity.stray.ambient", 0.8, 1.3),
];
const RIME_CUE: Cue = &[
    cue::layer(0, "entity.stray.ambient", 1.0, 1.6),
    cue::layer(0, "block.snow.place", 0.8, 1.3),
    cue::layer(6, "entity.player.hurt_freeze", 0.6, 1.4),
];
const SNAP_CUE: Cue = &[
    cue::layer(0, "entity.stray.ambient", 1.0, 2.0),
    cue::layer(0, "block.glass.break", 0.8, 1.8),
    cue::layer(4, "entity.generic.explode", 0.5, 1.5),
];
const GUARD_CUE: Cue = &[
    cue::layer(0, "entity.skeleton.ambient", 1.0, 2.0),
    cue::layer(0, "entity.stray.ambient", 0.8, 2.0),
    cue::layer(3, "block.snow.place", 0.7, 1.5),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 2.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 40,
    recovery_seconds: 1.3,
    base_armor: 8.0,
    base_toughness: 2.0,
    melee_damage: 8.0,
    knockback: 0.2,
    fire_resistance: false,
    icon: ARROW,
    glow: 0x9FD4E8,
    transition_sound: "minecraft:entity.stray.ambient",
    death_sound: "minecraft:entity.stray.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Watch::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Rimebound Archer, a stray still keeping a post nobody remembers giving it. Saved changes\n\
         # apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&specials::line_config("glacial_shot", &GLACIAL));
    text.push_str(&specials::steps_config("icicle_fall", &ICICLE));
    text.push_str(&specials::zone_config("rime", &RIME));
    text.push_str(&moves::burst_config("snap", &SNAP));
    text.push_str(
        "\n[guard]\n\
         # How many of the watch answer its call.\n\
         count = 2\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many tipped arrows the altar's offering needs.\n\
         offering_count = 8\n",
    );
    text
}

struct Settings {
    guard: usize,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            guard: values.count("guard.count", 2, 0, 8),
        }
    }
}

pub struct Watch {
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Watch {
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
        if settings.guard == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, KIND, settings.guard, 3.0);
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

impl Brain for Watch {
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:leather_helmet", EquipmentSlot::Head, "Rimebound Hood"),
            ("minecraft:leather_chestplate", EquipmentSlot::Chest, "Rimebound Coat"),
            ("minecraft:leather_leggings", EquipmentSlot::Legs, "Rimebound Wraps"),
            ("minecraft:leather_boots", EquipmentSlot::Feet, "Rimebound Boots"),
            (BOW, EquipmentSlot::MainHand, "The Long Watch"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
        // A quiver in the off hand: the display only, so the watch never runs dry.
        if let Some(quiver) = variant::gear(cx.host, ARROW, "Frosted Quiver", false) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::OffHand, Some(quiver));
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let kind = Kind::Physical;

        let glacial = Style {
            cue: GLACIAL_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.arrow.hit_player",
            kind,
            icon: ARROW,
            glow: 0x9FD4E8,
        };
        let icicle = Style {
            cue: ICICLE_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.glass.break",
            kind,
            icon: "minecraft:pointed_dripstone",
            glow: 0xC8E8FF,
        };
        let rime = Style {
            cue: RIME_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.snow.place",
            kind: Kind::Soul,
            icon: SNOW,
            glow: 0xC8E8FF,
        };
        let snap = Style {
            cue: SNAP_CUE,
            ground: particles.large_smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.glass.break",
            kind: Kind::Soul,
            icon: "minecraft:snowball",
            glow: 0xC8E8FF,
        };
        let guard = Style {
            cue: GUARD_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.skeleton.ambient",
            kind,
            icon: "",
            glow: 0,
        };

        let low = cx.health_fraction() <= 0.5;
        let roll = rng.unit();
        if !low {
            if roll < 0.40 {
                Line::start(cx, rng, target.id(), NAME, "glacial_shot", &GLACIAL, glacial)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else if roll < 0.66 {
                Steps::start(cx, rng, target.id(), NAME, "icicle_fall", &ICICLE, icicle)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else if roll < 0.86 {
                let aim = cx.aim_at(Some(target.id()), REACH)?;
                Zone::start(cx, rng, aim, NAME, "rime", &RIME, rime)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                self.adds.retain(|id| Self::alive(cx, *id));
                if self.adds.is_empty() {
                    self.call(cx, guard)
                } else {
                    Line::start(cx, rng, target.id(), NAME, "glacial_shot", &GLACIAL, glacial)
                        .map(|move_| Box::new(move_) as Box<dyn Attack>)
                }
            }
        } else if roll < 0.22 {
            Line::start(cx, rng, target.id(), NAME, "glacial_shot", &GLACIAL, glacial)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.42 {
            Steps::start(cx, rng, target.id(), NAME, "icicle_fall", &ICICLE, icicle)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.60 {
            let aim = cx.aim_at(Some(target.id()), REACH)?;
            Zone::start(cx, rng, aim, NAME, "rime", &RIME, rime)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.78 {
            Burst::start(cx, NAME, "snap", &SNAP, snap)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.call(cx, guard)
            } else {
                Burst::start(cx, NAME, "snap", &SNAP, snap)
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
                fx::points(cx.host, cx.level, particles.smoke, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.stray.ambient",
                eyes,
                3.0,
                0.7,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [0.8; 3], 0.05, 30);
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
                particles.smoke,
                [at[0], at[1] + 0.6, at[2]],
                [0.8; 3],
                0.1,
                40,
            );
            fx::burst(cx.host, cx.level, particles.explosion, at, [0.6; 3], 0.0, 2);
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves::discard(host, &mut self.adds);
    }
}
